import type { Locale } from './format'

const tr = {
  'drop.title': 'Dosyaları buraya bırakın',
  'drop.or': 'Video (MP4, MOV, MKV, AVI, WebM) ve fotoğraf (JPG, PNG, WebP, BMP, TIFF)',
  'drop.button': 'Dosya seç',
  'list.label': 'Dosyalar',
  'action.label': 'İşlem',
  'action.compress': 'Küçült',
  'action.convert': 'Dönüştür',
  'quality.label': 'Kalite',
  'quality.high': 'Yüksek kalite',
  'quality.balanced': 'Dengeli',
  'quality.small': 'En küçük',
  'format.video': 'Video formatı',
  'format.image': 'Fotoğraf formatı',
  'target.label': 'Hedef video boyutu (MB)',
  'target.placeholder': 'İsteğe bağlı',
  'edge.label': 'En uzun kenar',
  'edge.none': 'Değiştirme',
  'output.label': 'Kayıt yeri',
  'output.beside': 'Kaynağın yanı',
  'output.choose': 'Klasör seç',
  'button.start': 'Başlat',
  'button.cancel': 'İptal et',
  'button.retry': 'Tekrar dene',
  'button.reveal': 'Klasörde göster',
  'button.remove': 'Listeden kaldır',
  'button.details': 'Ayrıntılar',
  'button.theme': 'Temayı değiştir',
  'button.language': 'Switch to English',
  'progress.label': 'İlerleme',
  'status.ready': 'Hazır',
  'status.queued': 'Sırada',
  'status.notSmaller': 'Daha fazla küçülmedi, dosya oluşturulmadı',
  'status.cancelled': 'İptal edildi',
  'note.png': 'PNG kayıpsızdır, az küçülür. Daha küçük dosya için Dönüştür ile WebP veya JPG seçin.',
  'note.metadata': 'Fotoğrafların çekim tarihi ve konum bilgisi çıktıda korunmayabilir.',
  'error.unsupported': 'Bu dosya türü desteklenmiyor.',
  'error.unreadable': 'Dosya açılamadı. Bozuk veya taşınmış olabilir.',
  'error.noDuration': 'Videonun süresi okunamadığı için hedef boyut uygulanamıyor.',
  'error.targetTooSmall': 'Bu video için hedef boyut çok küçük. Daha büyük bir değer girin.',
  'error.ffmpeg': 'İşlem tamamlanamadı.',
  'error.io': 'Dosya yazılamadı. Klasör iznini ve boş disk alanını kontrol edin.',
  'error.unknown': 'Beklenmeyen bir hata oluştu.',
}

export type MessageKey = keyof typeof tr

const en: Record<MessageKey, string> = {
  'drop.title': 'Drop files here',
  'drop.or': 'Videos (MP4, MOV, MKV, AVI, WebM) and photos (JPG, PNG, WebP, BMP, TIFF)',
  'drop.button': 'Choose files',
  'list.label': 'Files',
  'action.label': 'Action',
  'action.compress': 'Compress',
  'action.convert': 'Convert',
  'quality.label': 'Quality',
  'quality.high': 'High quality',
  'quality.balanced': 'Balanced',
  'quality.small': 'Smallest',
  'format.video': 'Video format',
  'format.image': 'Photo format',
  'target.label': 'Target video size (MB)',
  'target.placeholder': 'Optional',
  'edge.label': 'Longest side',
  'edge.none': 'Keep',
  'output.label': 'Save to',
  'output.beside': 'Next to the original',
  'output.choose': 'Choose folder',
  'button.start': 'Start',
  'button.cancel': 'Cancel',
  'button.retry': 'Try again',
  'button.reveal': 'Show in folder',
  'button.remove': 'Remove from list',
  'button.details': 'Details',
  'button.theme': 'Change theme',
  'button.language': "Türkçe'ye geç",
  'progress.label': 'Progress',
  'status.ready': 'Ready',
  'status.queued': 'Waiting',
  'status.notSmaller': 'Could not get smaller, no file was written',
  'status.cancelled': 'Cancelled',
  'note.png': 'PNG is lossless and shrinks little. For a smaller file, Convert to WebP or JPG.',
  'note.metadata': 'Capture date and location of photos may not be kept in the output.',
  'error.unsupported': 'This file type is not supported.',
  'error.unreadable': 'The file could not be opened. It may be damaged or moved.',
  'error.noDuration': 'The video length is unknown, so a target size cannot be applied.',
  'error.targetTooSmall': 'The target is too small for this video. Enter a larger value.',
  'error.ffmpeg': 'The file could not be processed.',
  'error.io': 'The file could not be written. Check folder permission and free disk space.',
  'error.unknown': 'Something unexpected went wrong.',
}

export const messages: Record<Locale, Record<MessageKey, string>> = { tr, en }

export function t(key: MessageKey, locale: Locale): string {
  return messages[locale][key]
}

export function errorKey(code: string): MessageKey {
  const key = `error.${code}`
  return key in tr ? (key as MessageKey) : 'error.unknown'
}
